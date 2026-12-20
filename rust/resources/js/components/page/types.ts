export interface PageTag {
    id: number;
    name: string;
}

export interface PageCardData {
    title: string | null;
    url: string;
    image: string | null;
    excerpt: string;
    date: string;
}

export interface TextBlockData {
    type: 'text';
    id: number;
    title: string;
    text: string;
}

export interface ImageBlockData {
    type: 'image';
    id: number;
    src: string;
    alt: string;
    caption: string;
}

export interface TestAnswerData {
    id: number;
    answer: string | null;
    answer_image: string | null;
}

export interface TestQuestionData {
    id: number;
    question: string | null;
    question_image: string | null;
    multiple_choice: boolean;
    answers: TestAnswerData[];
}

export interface TestBlockData {
    type: 'test';
    id: number;
    title: string;
    questions: TestQuestionData[];
}

export interface CodeRunnerTestData {
    input: string;
    output: string;
}

export interface CodeRunnerBlockData {
    type: 'coderunner';
    id: number;
    default_code: string;
    default_input: string;
    tests: CodeRunnerTestData[];
}

export interface UnknownBlockData {
    type: string;
    id: number;
}

export type PageBlock = TextBlockData | ImageBlockData | TestBlockData | CodeRunnerBlockData | UnknownBlockData;
